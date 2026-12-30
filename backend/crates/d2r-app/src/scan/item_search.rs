//! Item search: the items kept by the
//! filters, their facets, their copies grouped, sorted and paged.

use std::cmp::Reverse;
use std::collections::HashMap;

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::describe::described_item::DescribedItem;
use d2r_core::search::{normalize, sort_text};
use d2r_core::text::not_blank;
use d2r_game_data::codec_tables::Category;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;

use crate::scan::items_dto::{Facet, ItemGroup, ItemPage, ItemRecord};
use crate::scan::search_index::{IndexedItem, ItemQuery, Sort, matching};
use crate::scan::snapshot::Snapshot;

/// Qualities in the order of their facet and of the sort by quality.
const QUALITY_ORDER: [&str; 10] = [
    "unique", "set", "runeword", "rare", "crafted", "magic", "tempered", "superior", "normal",
    "inferior",
];
/// Rank of a quality missing from [`QUALITY_ORDER`] in the sort by quality.
const OTHER_QUALITY_RANK: i64 = 99;

/// The page of the items of `snapshot` found by `query`, with their facets.
pub fn search_items(snapshot: &Snapshot, query: &ItemQuery) -> ItemPage {
    let kind = snapshot.game_mode.game_kind;
    search(&snapshot.items, query, kind, snapshot.languages.items)
}

/// The identifiers (`ItemRecord.id`) of the items of `items` that the text `q` finds, every copy,
/// in their order: those of all the pages of [`search_items`] for this text alone.
pub fn found_ids(items: &[IndexedItem], q: Option<String>) -> Vec<String> {
    let query = ItemQuery {
        q,
        ..ItemQuery::default()
    };
    matching(items, &query)
        .into_iter()
        .map(|item| item.record.id.clone())
        .collect()
}

/// The page of the items of `items`, of the kind of game `kind` and described in `language`,
/// found by `query`, with their facets: those of the categories, qualities and base types are
/// counted before the filter they choose from.
fn search(
    items: &[IndexedItem],
    query: &ItemQuery,
    kind: GameKind,
    language: Language,
) -> ItemPage {
    let categories = listed(query.category.as_deref());
    let qualities = listed(query.quality.as_deref());
    let codes = listed(query.code.as_deref());
    let key = not_blank(query.key.as_deref());
    let catalogue = Catalogue::game(kind);
    let mut facets = Facets::default();
    let mut found: Vec<&ItemRecord> = Vec::new();
    let records = matching(items, query)
        .into_iter()
        .map(|item| &item.record)
        .filter(|record| key.is_none_or(|key| key == group_key(record)));
    for record in records {
        let item = &record.item;
        let in_category = keeps(&categories, item.category.code());
        let of_quality = keeps(&qualities, quality_key(record));
        facets.count(record, in_category, of_quality, !categories.is_empty());
        if in_category && of_quality && keeps(&codes, &item.code) {
            found.push(record);
            facets.count_owner(record);
        }
    }
    found.sort_by_cached_key(|record| sort_key(query.sort, record));
    let total = found.len();
    let groups = group(found);
    let (page, size) = (query.page, query.size.get());
    let from = (page as usize)
        .saturating_mul(size as usize)
        .min(groups.len());
    let to = (from + size as usize).min(groups.len());
    let [categories, qualities, owners, codes] = facets.sorted();
    ItemPage {
        total,
        entry_total: groups.len(),
        page,
        size,
        entries: groups[from..to]
            .iter()
            .map(|(key, copies)| ItemGroup {
                key: key.clone(),
                catalogue_key: catalogue.key_of(&copies[0].item, language),
                items: copies.iter().map(|record| (*record).clone()).collect(),
            })
            .collect(),
        categories,
        qualities,
        owners,
        codes,
    }
}

/// The copies of `sorted` grouped by [`group_key`], each group where its first copy is; in a
/// group, the active owners first, then by owner name ([`sort_text`]), then by location label.
fn group(sorted: Vec<&ItemRecord>) -> Vec<(String, Vec<&ItemRecord>)> {
    let mut groups: Vec<(String, Vec<&ItemRecord>)> = Vec::new();
    let mut positions: HashMap<String, usize> = HashMap::new();
    for record in sorted {
        let key = group_key(record);
        match positions.get(&key) {
            Some(&position) => groups[position].1.push(record),
            None => {
                positions.insert(key.clone(), groups.len());
                groups.push((key, vec![record]));
            }
        }
    }
    for (_, copies) in &mut groups {
        copies.sort_by_cached_key(|record| {
            (
                record.archived,
                sort_text(&record.owner_name),
                record.location_label.clone(),
            )
        });
    }
    groups
}

/// Key of the group of `record`: `unique:<id>`, `set:<id>`,
/// `runeword:<normalized name>:<category key of the base>` (a runeword made in a weapon and the
/// same one made in a shield are two groups), otherwise `item:<item id>`.
fn group_key(record: &ItemRecord) -> String {
    copies_key(&record.item).unwrap_or_else(|| format!("item:{}", record.id))
}

/// Key of the group of the copies of `item`, a unique, a set item or a runeword (see
/// [`group_key`]); none for another item, which has no copies.
pub(crate) fn copies_key(item: &DescribedItem) -> Option<String> {
    if let Some(id) = item.unique_id {
        Some(format!("unique:{id}"))
    } else if let Some(id) = item.set_item_id {
        Some(format!("set:{id}"))
    } else if item.runeword {
        Some(format!(
            "runeword:{}:{}",
            normalize(&item.name),
            item.category.code()
        ))
    } else {
        None
    }
}

/// Sort key of `record` in the order `sort`: its first criterion, then its name ([`sort_text`]).
fn sort_key(sort: Sort, record: &ItemRecord) -> (SortRank, String) {
    let rank = match sort {
        Sort::Name => SortRank::None,
        Sort::Owner => SortRank::Text(sort_text(&record.owner_name)),
        Sort::Quality => SortRank::Number(
            QUALITY_ORDER
                .iter()
                .position(|quality| *quality == quality_key(record))
                .map_or(OTHER_QUALITY_RANK, |rank| rank as i64),
        ),
        Sort::Level => SortRank::Number(-i64::from(record.item.level_req.unwrap_or(0))),
    };
    (rank, sort_text(&record.item.name))
}

/// First criterion of a sort: nothing, a text or a number, of the same kind for every item.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum SortRank {
    None,
    Text(String),
    Number(i64),
}

/// Facets being counted, their values in the order they are met.
#[derive(Default)]
struct Facets {
    categories: Vec<Facet>,
    qualities: Vec<Facet>,
    owners: Vec<Facet>,
    bases: Vec<BaseType>,
}

/// A base type of the categories asked: the bases of the same name (the grand charm `cm3` and
/// the Sunder charm `cs2`) make one.
struct BaseType {
    name: String,
    /// Codes of the bases, each once.
    codes: Vec<String>,
    /// Number of items.
    count: usize,
}

impl Facets {
    /// Counts `record` in the facets of the categories if it is `of_quality`, of the qualities
    /// if it is `in_category`, and of the base types if it is both and some category is `asked`.
    fn count(&mut self, record: &ItemRecord, in_category: bool, of_quality: bool, asked: bool) {
        let item = &record.item;
        if of_quality {
            increment(
                &mut self.categories,
                item.category.code(),
                item.category_label,
            );
        }
        if in_category {
            increment(&mut self.qualities, quality_key(record), item.quality_label);
        }
        if in_category && of_quality && asked {
            let position = match self
                .bases
                .iter()
                .position(|base| base.name == item.base_name)
            {
                Some(position) => position,
                None => {
                    self.bases.push(BaseType {
                        name: item.base_name.clone(),
                        codes: Vec::new(),
                        count: 0,
                    });
                    self.bases.len() - 1
                }
            };
            let base = &mut self.bases[position];
            if !base.codes.contains(&item.code) {
                base.codes.push(item.code.clone());
            }
            base.count += 1;
        }
    }

    /// Counts the owner of `record`, found: its name, followed by its archive folder.
    fn count_owner(&mut self, record: &ItemRecord) {
        let label = if record.archived {
            format!("{} ({})", record.owner_name, record.folder)
        } else {
            record.owner_name.clone()
        };
        increment(&mut self.owners, &record.owner_id, &label);
    }

    /// The facets of the categories and of the qualities in their order (the unknown ones
    /// last), of the owners by decreasing count, and of the base types by key, a key being
    /// the sorted codes of the type separated by commas.
    fn sorted(self) -> [Vec<Facet>; 4] {
        let categories = ordered(self.categories, |key| {
            Category::PRIORITY
                .iter()
                .position(|category| category.code() == key)
        });
        let qualities = ordered(self.qualities, |key| {
            QUALITY_ORDER.iter().position(|quality| *quality == key)
        });
        let mut owners = self.owners;
        owners.sort_by_key(|facet| Reverse(facet.count));
        let mut codes: Vec<Facet> = self
            .bases
            .into_iter()
            .map(|mut base| {
                base.codes.sort();
                Facet {
                    key: base.codes.join(","),
                    label: base.name,
                    count: base.count,
                }
            })
            .collect();
        codes.sort_by(|a, b| a.key.cmp(&b.key));
        [categories, qualities, owners, codes]
    }
}

/// Key of the quality of `record` in the facets and the sort: `runeword` for a runeword.
fn quality_key(record: &ItemRecord) -> &str {
    if record.item.runeword {
        "runeword"
    } else {
        record.item.quality
    }
}

/// The values of the filter `text`, between commas, without the empty ones: none when it is
/// missing or blank.
fn listed(text: Option<&str>) -> Vec<&str> {
    not_blank(text).map_or_else(Vec::new, |text| {
        text.split(',').filter(|value| !value.is_empty()).collect()
    })
}

/// Whether a filter on the values `asked` keeps `value`: one of them, or any if none is asked.
fn keeps(asked: &[&str], value: &str) -> bool {
    asked.is_empty() || asked.contains(&value)
}

/// Counts one more item for the value `key` of `facet`, labelled `label` when first met.
fn increment(facet: &mut Vec<Facet>, key: &str, label: &str) {
    match facet.iter_mut().find(|value| value.key == key) {
        Some(value) => value.count += 1,
        None => facet.push(Facet {
            key: key.to_owned(),
            label: label.to_owned(),
            count: 1,
        }),
    }
}

/// `facet` sorted by the rank `rank` gives to its keys, the unknown ones last.
fn ordered(mut facet: Vec<Facet>, rank: impl Fn(&str) -> Option<usize>) -> Vec<Facet> {
    facet.sort_by_key(|value| rank(&value.key).unwrap_or(usize::MAX));
    facet
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::scan_labels::{Location, category_label};
    use d2r_game_data::codec_tables::Category;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_save::item::{FLAG_RUNEWORD, Item, ItemFlags, QualityData};
    use d2r_test_tag::tag;

    use crate::scan::items_dto::{ContentHash, Facet, ItemPage, ItemRecord, OwnerKind};
    use crate::scan::search_index::{IndexedItem, ItemPageSize, ItemQuery, Sort};

    /// The page of `items`, of Reign of the Warlock and described in English, found by `query`.
    fn search_items(items: &[IndexedItem], query: &ItemQuery) -> ItemPage {
        super::search(items, query, GameKind::Warlock, Language::En)
    }

    /// The item number `n` of the active character Azula, named `name`, changed by `change`.
    fn item(n: usize, name: &str, change: impl FnOnce(&mut ItemRecord)) -> IndexedItem {
        let mut record = ItemRecord {
            id: format!("/Azula#{n}"),
            item: ItemDescriber::game(GameKind::Warlock).describe_item(
                &Item {
                    code: "r08".to_owned(),
                    ..Item::new(0)
                },
                1,
                Language::En,
            ),
            owner_type: OwnerKind::Character,
            owner_id: "/Azula".to_owned(),
            owner_name: "Azula".to_owned(),
            owner_class: Some("Warlock".to_owned()),
            owner_class_id: Some(7),
            folder: String::new(),
            archived: false,
            location: Location::Inventory,
            location_label: "Inventory".to_owned(),
            x: 0,
            y: 0,
            content_hash: ContentHash(0),
            compact: false,
            duplicate_id: false,
        };
        record.item.name = name.to_owned();
        change(&mut record);
        IndexedItem::new(record)
    }

    /// The item number `n`, named `name`, as it is.
    fn named(n: usize, name: &str) -> IndexedItem {
        item(n, name, |_| {})
    }

    /// A page of `size` entries.
    fn page_size(size: u32) -> ItemPageSize {
        ItemPageSize::new(size).expect("a size from 1 to 1000")
    }

    /// Identifiers of the items of each entry of `page`.
    fn entries(page: &ItemPage) -> Vec<Vec<&str>> {
        page.entries
            .iter()
            .map(|group| group.items.iter().map(|r| r.id.as_str()).collect())
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_items_are_sorted_by_normalized_name_then_paged() {
        // the order of `str`, by code point: a character beyond U+FFFF comes after U+FF5E
        let items = [
            named(0, "\u{FF5E}"),
            named(1, "Éclat"),
            named(2, "\u{1F600}"),
            named(3, "eclat"),
            named(4, "Zod"),
        ];
        let page = |page, size| {
            search_items(
                &items,
                &ItemQuery {
                    page,
                    size: page_size(size),
                    ..ItemQuery::default()
                },
            )
        };
        let all = search_items(&items, &ItemQuery::default());
        assert_eq!(
            (all.total, all.entry_total, all.page, all.size),
            (5, 5, 0, 100)
        );
        assert_eq!(
            entries(&all),
            [
                ["/Azula#1"],
                ["/Azula#3"],
                ["/Azula#4"],
                ["/Azula#0"],
                ["/Azula#2"]
            ]
        );
        let second = page(1, 2);
        assert_eq!((second.page, second.size), (1, 2));
        assert_eq!(entries(&second), [["/Azula#4"], ["/Azula#0"]]);
        assert_eq!(entries(&page(2, 2)), [["/Azula#2"]]);
        assert!(entries(&page(3, 2)).is_empty());
    }

    #[tag(unit)]
    #[test]
    fn a_page_holds_from_1_to_1000_entries_and_a_far_page_is_empty_without_overflow() {
        let items: Vec<IndexedItem> = (0..1002).map(|n| named(n, "Zod")).collect();
        let bounds = [(0, 1), (0, 1000), (1, 1000), (u32::MAX, 1000)].map(|(page, size)| {
            let found = search_items(
                &items,
                &ItemQuery {
                    page,
                    size: page_size(size),
                    ..ItemQuery::default()
                },
            );
            (found.page, found.size, found.entries.len())
        });
        assert_eq!(
            bounds,
            [
                (0, 1, 1),
                (0, 1000, 1000),
                (1, 1000, 2),
                (u32::MAX, 1000, 0)
            ]
        );
    }

    /// The item number `n`, named `name`, of `category`, of the quality `quality` (labelled
    /// `quality_label`), of the base `base_name` and `code`, held by Azula.
    fn kind(
        n: usize,
        name: &str,
        category: Category,
        [quality, quality_label]: [&'static str; 2],
        [base_name, code]: [&str; 2],
    ) -> IndexedItem {
        item(n, name, |record| {
            let item = &mut record.item;
            item.category = category;
            item.category_label = category_label(category, Language::En);
            item.quality = quality;
            item.quality_label = quality_label;
            item.base_name = base_name.to_owned();
            item.code = code.to_owned();
        })
    }

    /// Items of several categories, qualities, bases and owners.
    fn assorted() -> Vec<IndexedItem> {
        let unique = ["unique", "Unique"];
        let magic = ["magic", "Magic"];
        let mut lydia = kind(
            1,
            "Tal Rune",
            Category::Rune,
            ["normal", "Normal"],
            ["Tal Rune", "r07"],
        );
        lydia.record.id = "Mules/Lydia#1".to_owned();
        lydia.record.owner_id = "Mules/Lydia".to_owned();
        lydia.record.owner_name = "Lydia".to_owned();
        lydia.record.folder = "Mules".to_owned();
        lydia.record.archived = true;
        let mut eikar = kind(
            7,
            "Key",
            Category::Misc,
            ["unknown", "Unknown"],
            ["Key", "key"],
        );
        eikar.record.id = "/Eikar#7".to_owned();
        eikar.record.owner_id = "/Eikar".to_owned();
        eikar.record.owner_name = "Eikar".to_owned();
        let mut spirit = kind(
            2,
            "Spirit",
            Category::Weapon,
            ["superior", "Superior"],
            ["Crystal Sword", "crs"],
        );
        spirit.record.item.runeword = true;
        spirit.record.item.quality_label = "Runeword";
        vec![
            lydia,
            kind(0, "Shako", Category::Helm, unique, ["Shako", "uap"]),
            spirit,
            kind(5, "Sunder", Category::Charm, unique, ["Grand Charm", "cs2"]),
            kind(
                3,
                "Grand Charm",
                Category::Charm,
                magic,
                ["Grand Charm", "cm3"],
            ),
            kind(
                4,
                "Gheed's Fortune",
                Category::Charm,
                unique,
                ["Grand Charm", "cm3"],
            ),
            kind(
                6,
                "Small Charm",
                Category::Charm,
                magic,
                ["Small Charm", "cm1"],
            ),
            eikar,
        ]
    }

    fn facet(key: &str, label: &str, count: usize) -> Facet {
        Facet {
            key: key.to_owned(),
            label: label.to_owned(),
            count,
        }
    }

    /// Search of `items` in `category`, `quality` and `code`.
    fn filtered(items: &[IndexedItem], [category, quality, code]: [Option<&str>; 3]) -> ItemPage {
        search_items(
            items,
            &ItemQuery {
                category: category.map(str::to_owned),
                quality: quality.map(str::to_owned),
                code: code.map(str::to_owned),
                ..ItemQuery::default()
            },
        )
    }

    #[tag(unit)]
    #[test]
    fn the_facets_count_the_items_found_in_their_order() {
        let page = filtered(&assorted(), [None, Some(" "), Some("")]);
        assert_eq!(page.total, 8);
        assert_eq!(
            page.categories,
            [
                facet("rune", "Runes", 1),
                facet("char", "Charms", 4),
                facet("helm", "Helms", 1),
                facet("weap", "Weapons", 1),
                facet("misc", "Misc", 1),
            ]
        );
        assert_eq!(
            page.qualities,
            [
                facet("unique", "Unique", 3),
                facet("runeword", "Runeword", 1),
                facet("magic", "Magic", 2),
                facet("normal", "Normal", 1),
                facet("unknown", "Unknown", 1),
            ]
        );
        assert_eq!(
            page.owners,
            [
                facet("/Azula", "Azula", 6),
                facet("Mules/Lydia", "Lydia (Mules)", 1),
                facet("/Eikar", "Eikar", 1),
            ]
        );
        assert!(page.codes.is_empty());
    }

    #[tag(unit)]
    #[test]
    fn a_category_keeps_its_items_and_gives_its_base_types() {
        let page = filtered(&assorted(), [Some("char"), None, None]);
        assert_eq!(
            entries(&page),
            [["/Azula#4"], ["/Azula#3"], ["/Azula#6"], ["/Azula#5"]]
        );
        assert_eq!(page.categories.len(), 5);
        assert_eq!(
            page.qualities,
            [facet("unique", "Unique", 2), facet("magic", "Magic", 2)]
        );
        assert_eq!(
            page.codes,
            [
                facet("cm1", "Small Charm", 1),
                facet("cm3,cs2", "Grand Charm", 3)
            ]
        );
        assert_eq!(page.owners, [facet("/Azula", "Azula", 4)]);
    }

    #[tag(unit)]
    #[test]
    fn the_facets_of_a_filter_ignore_it_but_follow_the_others() {
        let page = filtered(&assorted(), [Some("char"), Some("unique"), Some("cs2")]);
        assert_eq!(entries(&page), [["/Azula#5"]]);
        assert_eq!(
            page.categories,
            [facet("char", "Charms", 2), facet("helm", "Helms", 1)]
        );
        assert_eq!(
            page.qualities,
            [facet("unique", "Unique", 2), facet("magic", "Magic", 2)]
        );
        assert_eq!(page.codes, [facet("cm3,cs2", "Grand Charm", 2)]);
        assert_eq!(page.owners, [facet("/Azula", "Azula", 1)]);
        let runewords = filtered(&assorted(), [None, Some("runeword"), None]);
        assert_eq!(entries(&runewords), [["/Azula#2"]]);
    }

    #[tag(unit)]
    #[test]
    fn several_qualities_keep_the_items_of_any_of_them() {
        let page = filtered(&assorted(), [None, Some("runeword,magic"), None]);
        assert_eq!(entries(&page), [["/Azula#3"], ["/Azula#6"], ["/Azula#2"]]);
    }

    #[tag(unit)]
    #[test]
    fn several_categories_keep_the_items_of_any_of_them_and_give_their_base_types() {
        let page = filtered(&assorted(), [Some("weap,helm"), None, None]);
        assert_eq!(entries(&page), [["/Azula#0"], ["/Azula#2"]]);
        assert_eq!(
            page.codes,
            [facet("crs", "Crystal Sword", 1), facet("uap", "Shako", 1)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_facets_of_a_list_ignore_it_but_follow_the_others() {
        let lists = [Some("char,weap"), Some("runeword,unique"), None];
        let page = filtered(&assorted(), lists);
        assert_eq!(entries(&page), [["/Azula#4"], ["/Azula#2"], ["/Azula#5"]]);
        assert_eq!(
            page.categories,
            [
                facet("char", "Charms", 2),
                facet("helm", "Helms", 1),
                facet("weap", "Weapons", 1),
            ]
        );
        assert_eq!(
            page.qualities,
            [
                facet("unique", "Unique", 2),
                facet("runeword", "Runeword", 1),
                facet("magic", "Magic", 2),
            ]
        );
        assert_eq!(
            page.codes,
            [
                facet("cm3,cs2", "Grand Charm", 2),
                facet("crs", "Crystal Sword", 1),
            ]
        );
        assert_eq!(page.owners, [facet("/Azula", "Azula", 3)]);
    }

    #[tag(unit)]
    #[test]
    fn a_filter_is_split_on_commas_without_the_empty_values() {
        // two values `a` and `b` of each filter: `a` alone keeps 1 item, both keep 2
        let pairs = [["helm", "weap"], ["runeword", "normal"], ["uap", "r07"]];
        for (filter, [a, b]) in pairs.into_iter().enumerate() {
            let found = |text: String| {
                let mut filters = [None; 3];
                filters[filter] = Some(text.as_str());
                filtered(&assorted(), filters).total
            };
            assert_eq!(found(format!("{a},{b}")), 2, "{a}");
            // no value but empty ones asks for none
            assert_eq!(found(",".to_owned()), 8, "{a}");
            for list in [format!(",{a}"), format!("{a},"), format!("{a},,")] {
                assert_eq!(found(list.clone()), 1, "{list}");
            }
            assert_eq!(found(format!("{a},,{b}")), 2, "{a}");
            // a value given twice counts once, an unknown one keeps nothing
            assert_eq!(found(format!("{a},{a}")), 1, "{a}");
            assert_eq!(found(format!("nope,{a}")), 1, "{a}");
            assert_eq!(found("nope".to_owned()), 0, "{a}");
            // the spaces around a value count
            assert_eq!(found(format!("{a}, {b}")), 1, "{a}");
        }
    }

    /// Item `n` named `name`, held by `owner_name` (in `folder`, empty if active) at
    /// `location_label`.
    fn held(
        n: usize,
        name: &str,
        owner_name: &str,
        folder: &str,
        location_label: &str,
    ) -> IndexedItem {
        item(n, name, |record| {
            record.id = format!("{folder}/{owner_name}#{n}");
            record.owner_id = format!("{folder}/{owner_name}");
            record.owner_name = owner_name.to_owned();
            record.folder = folder.to_owned();
            record.archived = !folder.is_empty();
            record.location_label = location_label.to_owned();
        })
    }

    #[tag(unit)]
    #[test]
    fn the_ids_found_by_a_text_are_those_of_every_copy_in_the_order_of_the_items() {
        let shako = |n, owner| {
            let mut copy = held(n, "Shako", owner, "", "Inventory");
            copy.record.item.unique_id = Some(248);
            copy
        };
        let items = [
            named(0, "Zod Shako"),
            shako(1, "Zoe"),
            named(2, "Ring"),
            shako(3, "Aaron"),
        ];
        let ids = |q: Option<&str>| super::found_ids(&items, q.map(str::to_owned));
        assert_eq!(ids(Some("shako")), ["/Azula#0", "/Zoe#1", "/Aaron#3"]);
        assert_eq!(ids(Some("shako -zod")), ["/Zoe#1", "/Aaron#3"]);
        assert_eq!(ids(Some("amulet")), [""; 0]);
        for everything in [None, Some(""), Some("  ")] {
            assert_eq!(
                ids(everything),
                ["/Azula#0", "/Zoe#1", "/Azula#2", "/Aaron#3"],
                "{everything:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_copies_of_a_unique_a_set_item_or_a_runeword_are_one_entry_where_the_first_is() {
        let unique = |mut indexed: IndexedItem| {
            indexed.record.item.unique_id = Some(10);
            indexed
        };
        let set_item = |mut indexed: IndexedItem| {
            indexed.record.item.set_item_id = Some(10);
            indexed
        };
        let runeword = |mut indexed: IndexedItem| {
            indexed.record.item.runeword = true;
            indexed.record.item.category = Category::Weapon;
            indexed
        };
        let items = [
            unique(held(0, "Shako", "Lydia", "Mules", "Inventory")),
            set_item(held(1, "Tal Rasha's Lidless Eye", "Azula", "", "Stash")),
            unique(held(2, "Shako", "éva", "", "Stash")),
            unique(held(9, "Shako", "Fred", "", "Stash")),
            runeword(held(3, "Spirit", "Azula", "", "Stash")),
            held(4, "Jewel", "Azula", "", "Stash"),
            unique(held(5, "Shako", "Azula", "", "Stash")),
            runeword(held(6, "spirit", "Azula", "", "Inventory")),
            held(7, "Jewel", "Azula", "", "Stash"),
            unique(held(8, "Shako", "Azula", "", "Inventory")),
        ];
        let page = search_items(&items, &ItemQuery::default());
        assert_eq!((page.total, page.entry_total), (10, 5));
        let keys: Vec<&str> = page
            .entries
            .iter()
            .map(|group| group.key.as_str())
            .collect();
        assert_eq!(
            keys,
            [
                "item:/Azula#4",
                "item:/Azula#7",
                "unique:10",
                "runeword:spirit:weap",
                "set:10"
            ]
        );
        assert_eq!(
            entries(&page)[2..4],
            [
                vec!["/Azula#8", "/Azula#5", "/éva#2", "/Fred#9", "Mules/Lydia#0"],
                vec!["/Azula#6", "/Azula#3"]
            ]
        );
        let paged = search_items(
            &items,
            &ItemQuery {
                page: 1,
                size: page_size(3),
                ..ItemQuery::default()
            },
        );
        assert_eq!(
            entries(&paged),
            [vec!["/Azula#6", "/Azula#3"], vec!["/Azula#1"]]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_copies_of_a_runeword_are_one_entry_per_category_of_their_base() {
        let runeword = |n: usize, category: Category| {
            let mut indexed = held(n, "Spirit", "Azula", "", "Stash");
            indexed.record.item.runeword = true;
            indexed.record.item.category = category;
            indexed
        };
        let items = [
            runeword(0, Category::Weapon),
            runeword(1, Category::Shield),
            runeword(2, Category::Weapon),
        ];
        let page = search_items(&items, &ItemQuery::default());
        let keys: Vec<&str> = page
            .entries
            .iter()
            .map(|group| group.key.as_str())
            .collect();
        assert_eq!(keys, ["runeword:spirit:weap", "runeword:spirit:shld"]);
        assert_eq!(
            entries(&page),
            [vec!["/Azula#0", "/Azula#2"], vec!["/Azula#1"]]
        );
    }

    /// The key of each entry of the page of `items`, of the kind of game `kind`, described in
    /// `language`, with the key of its entry in the catalogue.
    fn catalogue_keys(
        items: Vec<Item>,
        kind: GameKind,
        language: Language,
    ) -> Vec<(String, Option<&'static str>)> {
        let items: Vec<IndexedItem> = items
            .iter()
            .enumerate()
            .map(|(n, saved)| {
                item(n, "", |record| {
                    record.item = ItemDescriber::game(kind).describe_item(saved, 99, language);
                })
            })
            .collect();
        super::search(&items, &ItemQuery::default(), kind, language)
            .entries
            .into_iter()
            .map(|group| (group.key, group.catalogue_key))
            .collect()
    }

    fn saved(code: &str, quality: QualityData) -> Item {
        Item {
            code: code.to_owned(),
            quality,
            ..Item::new(0)
        }
    }

    const NORMAL: QualityData = QualityData::Normal { charm_affix: None };

    #[tag(unit)]
    #[test]
    fn a_runeword_has_the_key_of_its_catalogue_entry_in_every_language_and_on_every_base() {
        let spirit = |code: &str| Item {
            flags: ItemFlags::new(FLAG_RUNEWORD),
            runeword_id: Some(20635),
            ..saved(code, NORMAL)
        };
        for (language, name) in [(Language::En, "spirit"), (Language::Fr, "esprit")] {
            assert_eq!(
                catalogue_keys(
                    vec![spirit("crs"), spirit("uit")],
                    GameKind::Warlock,
                    language
                ),
                [
                    (format!("runeword:{name}:weap"), Some("runeword:spirit")),
                    (format!("runeword:{name}:shld"), Some("runeword:spirit")),
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_unique_a_set_item_and_a_rune_have_the_key_of_their_catalogue_entry() {
        for (item, key, catalogue_key) in [
            (
                saved("uap", QualityData::Unique { row: 248 }),
                "unique:248",
                "unique:248",
            ),
            (
                saved("xtg", QualityData::Set { row: 92 }),
                "set:92",
                "set:92",
            ),
            (saved("r33", NORMAL), "item:/Azula#0", "rune:r33"),
        ] {
            assert_eq!(
                catalogue_keys(vec![item], GameKind::Warlock, Language::Fr),
                [(key.to_owned(), Some(catalogue_key))]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_the_catalogue_does_not_hold_has_no_catalogue_key() {
        let magic = QualityData::Magic {
            prefix: 0,
            suffix: 0,
        };
        for item in [
            saved("rin", magic),
            saved("cap", NORMAL),
            saved("gpy", NORMAL),
        ] {
            assert_eq!(
                catalogue_keys(vec![item], GameKind::Warlock, Language::En),
                [("item:/Azula#0".to_owned(), None)]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_unique_of_the_other_kind_of_game_has_no_catalogue_key() {
        // a sunder charm of the Expansion, which Reign of the Warlock leaves out
        let sunder_charm = || vec![saved("cm3", QualityData::Unique { row: 401 })];
        for (kind, catalogue_key) in [
            (GameKind::Expansion, Some("unique:401")),
            (GameKind::Warlock, None),
        ] {
            assert_eq!(
                catalogue_keys(sunder_charm(), kind, Language::En),
                [("unique:401".to_owned(), catalogue_key)]
            );
        }
    }

    /// Search of the group `key` among the items whose text matches `q`.
    fn of_key(items: &[IndexedItem], key: &str, q: Option<&str>) -> ItemPage {
        search_items(
            items,
            &ItemQuery {
                q: q.map(str::to_owned),
                key: Some(key.to_owned()),
                ..ItemQuery::default()
            },
        )
    }

    /// Two copies of a unique, a set item of the same number, a runeword in two weapons and a
    /// shield, and two plain items.
    fn keyed() -> Vec<IndexedItem> {
        let runeword = |mut indexed: IndexedItem, category: Category| {
            indexed.record.item.runeword = true;
            indexed.record.item.category = category;
            indexed
        };
        let mut items = vec![
            held(0, "Shako", "Lydia", "Mules", "Inventory"),
            held(1, "Shako", "Azula", "", "Stash"),
            held(2, "Lidless Eye", "Azula", "", "Stash"),
            runeword(held(3, "Spirit", "Lydia", "", "Stash"), Category::Weapon),
            runeword(held(4, "Spirit", "Azula", "", "Stash"), Category::Shield),
            runeword(held(5, "Spirit", "Azula", "", "Stash"), Category::Weapon),
            held(6, "Jewel", "Azula", "", "Stash"),
            held(7, "Jewel", "Azula", "", "Stash"),
        ];
        items[0].record.item.unique_id = Some(10);
        items[1].record.item.unique_id = Some(10);
        items[2].record.item.set_item_id = Some(10);
        items
    }

    #[tag(unit)]
    #[test]
    fn a_key_keeps_every_copy_of_its_group_in_their_usual_order() {
        for (key, copies) in [
            ("unique:10", vec!["/Azula#1", "Mules/Lydia#0"]),
            ("set:10", vec!["/Azula#2"]),
            ("runeword:spirit:weap", vec!["/Azula#5", "/Lydia#3"]),
            ("runeword:spirit:shld", vec!["/Azula#4"]),
            ("item:/Azula#7", vec!["/Azula#7"]),
        ] {
            let page = of_key(&keyed(), key, None);
            assert_eq!((page.total, page.entry_total), (copies.len(), 1), "{key}");
            assert_eq!(page.entries[0].key, key);
            assert_eq!(entries(&page), [copies], "{key}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_facets_count_the_copies_of_the_key_only() {
        let page = of_key(&keyed(), "runeword:spirit:shld", None);
        assert_eq!(page.categories.len(), 1);
        assert_eq!(page.qualities.len(), 1);
        assert_eq!(page.owners, [facet("/Azula", "Azula", 1)]);
    }

    #[tag(unit)]
    #[test]
    fn a_key_is_compared_exactly_and_an_unknown_one_gives_an_empty_page() {
        for key in ["unique:1", "unique:11", " unique:10", "UNIQUE:10", "nope"] {
            let page = of_key(&keyed(), key, None);
            assert_eq!((page.total, page.entry_total), (0, 0), "{key}");
            assert!(page.entries.is_empty(), "{key}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_blank_key_keeps_every_item() {
        let all = search_items(&keyed(), &ItemQuery::default());
        for key in ["", " "] {
            assert_eq!(of_key(&keyed(), key, None), all, "{key:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_key_and_a_text_keep_the_copies_that_match_both() {
        let found = of_key(&keyed(), "unique:10", Some("lydia"));
        assert_eq!(entries(&found), [["Mules/Lydia#0"]]);
        let none = of_key(&keyed(), "unique:10", Some("spirit"));
        assert_eq!(none.total, 0);
    }

    #[tag(unit)]
    #[test]
    fn a_name_with_a_ligature_is_sorted_as_its_two_letters() {
        let items = [
            named(0, "Zod"),
            named(1, "Ofir"),
            named(2, "Œil"),
            named(3, "Odin"),
            named(4, "Afro"),
            named(5, "Æther"),
        ];
        let page = search_items(&items, &ItemQuery::default());
        assert_eq!(
            entries(&page).concat().join(" "),
            "/Azula#5 /Azula#4 /Azula#3 /Azula#2 /Azula#1 /Azula#0"
        );
    }

    #[tag(unit)]
    #[test]
    fn an_owner_with_a_ligature_is_sorted_as_its_two_letters() {
        let items = [
            held(0, "Key", "Zed", "", "Stash"),
            held(1, "Key", "Ofir", "", "Stash"),
            held(2, "Key", "Œuf", "", "Stash"),
            held(3, "Key", "Odin", "", "Stash"),
        ];
        let page = search_items(
            &items,
            &ItemQuery {
                sort: Sort::Owner,
                ..ItemQuery::default()
            },
        );
        assert_eq!(
            entries(&page).concat(),
            ["/Odin#3", "/Œuf#2", "/Ofir#1", "/Zed#0"]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_copies_of_an_entry_are_sorted_by_owner_a_ligature_as_its_two_letters() {
        let items = [(0, "Zed"), (1, "Ofir"), (2, "Œuf"), (3, "Odin")].map(|(n, owner)| {
            let mut copy = held(n, "Shako", owner, "", "Stash");
            copy.record.item.unique_id = Some(10);
            copy
        });
        assert_eq!(
            entries(&search_items(&items, &ItemQuery::default())),
            [["/Odin#3", "/Œuf#2", "/Ofir#1", "/Zed#0"]]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_are_sorted_by_owner_quality_or_level_then_by_name() {
        let with = |indexed: IndexedItem, quality: &'static str, level_req: Option<i32>| {
            let mut indexed = indexed;
            indexed.record.item.quality = quality;
            indexed.record.item.level_req = level_req;
            indexed
        };
        let mut spirit = with(
            held(4, "Spirit", "Azula", "", "Stash"),
            "superior",
            Some(54),
        );
        spirit.record.item.runeword = true;
        let items = [
            with(held(0, "Shako", "Éva", "", "Stash"), "unique", Some(62)),
            with(held(1, "Jewel", "Azula", "", "Stash"), "magic", None),
            with(held(2, "Key", "eva", "", "Stash"), "unknown", Some(-1)),
            with(held(3, "Amulet", "Zed", "", "Stash"), "rare", Some(62)),
            spirit,
            with(held(5, "Tal Rune", "Azula", "", "Stash"), "normal", Some(0)),
        ];
        let sorted = [Sort::Owner, Sort::Quality, Sort::Level].map(|sort| {
            let page = search_items(
                &items,
                &ItemQuery {
                    sort,
                    ..ItemQuery::default()
                },
            );
            entries(&page).concat().join(" ")
        });
        assert_eq!(
            sorted,
            [
                "/Azula#1 /Azula#4 /Azula#5 /eva#2 /Éva#0 /Zed#3",
                "/Éva#0 /Azula#4 /Zed#3 /Azula#1 /Azula#5 /eva#2",
                "/Zed#3 /Éva#0 /Azula#4 /Azula#1 /Azula#5 /eva#2",
            ]
        );
    }
}
