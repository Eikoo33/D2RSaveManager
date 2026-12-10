//! Item search (port of `searchItems` of the Java `SaveLibrary`): the items kept by the
//! filters, their facets, their copies grouped, sorted and paged.

use std::cmp::Reverse;
use std::collections::HashMap;

use d2r_core::codec_tables::Category;
use d2r_core::search::normalize;

use crate::models::items::{Facet, ItemGroup, ItemPage, ItemRecord};
use crate::scan::save_files::java_key;
use crate::scan::search_index::{IndexedItem, ItemQuery, Sort, matching};

/// Entries per page when none is asked.
const DEFAULT_PAGE_SIZE: i32 = 100;
/// Most entries per page.
const MAX_PAGE_SIZE: i32 = 1000;
/// Qualities in the order of their facet and of the sort by quality.
const QUALITY_ORDER: [&str; 10] = [
    "unique", "set", "runeword", "rare", "crafted", "magic", "tempered", "superior", "normal",
    "inferior",
];
/// Rank of a quality missing from [`QUALITY_ORDER`] in the sort by quality.
const OTHER_QUALITY_RANK: i64 = 99;

/// The page of the items of `items` found by `query`, with their facets: those of the
/// categories, qualities and base types are counted before the filter they choose from.
pub fn search_items(items: &[IndexedItem], query: &ItemQuery) -> ItemPage {
    let category = not_blank(query.category.as_deref());
    let quality = not_blank(query.quality.as_deref());
    let codes = not_blank(query.code.as_deref()).map_or_else(Vec::new, java_split);
    let mut facets = Facets::default();
    let mut found: Vec<&ItemRecord> = Vec::new();
    for record in matching(items, query).into_iter().map(|item| &item.record) {
        let item = &record.item;
        let in_category = category.is_none_or(|category| category == item.category.code());
        let of_quality = quality.is_none_or(|quality| quality == quality_key(record));
        facets.count(record, in_category, of_quality, category.is_some());
        if in_category && of_quality && (codes.is_empty() || codes.contains(&item.code.as_str())) {
            found.push(record);
            facets.count_owner(record);
        }
    }
    found.sort_by_cached_key(|record| sort_key(query.sort, record));
    let total = found.len();
    let groups = group(found);
    let (page, size) = page_bounds(query);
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
                items: copies.iter().map(|record| (*record).clone()).collect(),
            })
            .collect(),
        categories,
        qualities,
        owners,
        codes,
    }
}

/// Page and size asked by `query`: a negative page is the first, a size of 0 or less is the
/// default one, and a size is at most [`MAX_PAGE_SIZE`].
fn page_bounds(query: &ItemQuery) -> (i32, i32) {
    let size = if query.size <= 0 {
        DEFAULT_PAGE_SIZE
    } else {
        query.size.min(MAX_PAGE_SIZE)
    };
    (query.page.max(0), size)
}

/// The copies of `sorted` grouped by [`group_key`], each group where its first copy is; in a
/// group, the active owners first, then by normalized owner name, then by location label.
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
                java_key(&normalize(&record.owner_name)),
                java_key(&record.location_label),
            )
        });
    }
    groups
}

/// Key of the group of `record`: `unique:<id>`, `set:<id>`, `runeword:<normalized name>`
/// (whatever the base), otherwise `item:<item id>`.
fn group_key(record: &ItemRecord) -> String {
    let item = &record.item;
    if let Some(id) = item.unique_id {
        format!("unique:{id}")
    } else if let Some(id) = item.set_item_id {
        format!("set:{id}")
    } else if item.runeword {
        format!("runeword:{}", normalize(&item.name))
    } else {
        format!("item:{}", record.id)
    }
}

/// Sort key of `record` in the order `sort`: its first criterion, then its normalized name.
fn sort_key(sort: Sort, record: &ItemRecord) -> (SortRank, Vec<u16>) {
    let rank = match sort {
        Sort::Name => SortRank::None,
        Sort::Owner => SortRank::Text(java_key(&normalize(&record.owner_name))),
        Sort::Quality => SortRank::Number(
            QUALITY_ORDER
                .iter()
                .position(|quality| *quality == quality_key(record))
                .map_or(OTHER_QUALITY_RANK, |rank| rank as i64),
        ),
        Sort::Level => SortRank::Number(-i64::from(record.item.level_req.unwrap_or(0))),
    };
    (rank, java_key(&normalize(&record.item.name)))
}

/// First criterion of a sort: nothing, a text or a number, of the same kind for every item.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum SortRank {
    None,
    Text(Vec<u16>),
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

/// A base type of the category asked: the bases of the same name (the grand charm `cm3` and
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
    /// if it is `in_category`, and of the base types if it is both and a category is `asked`.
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
                base.codes.sort_by_cached_key(|code| java_key(code));
                Facet {
                    key: base.codes.join(","),
                    label: base.name,
                    count: base.count,
                }
            })
            .collect();
        codes.sort_by_cached_key(|facet| java_key(&facet.key));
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

/// `text`, unless none or blank.
fn not_blank(text: Option<&str>) -> Option<&str> {
    text.filter(|text| !text.trim().is_empty())
}

/// Parts of `text` between commas, like `String.split(",")` in Java: the trailing empty parts
/// are dropped.
fn java_split(text: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = text.split(',').collect();
    let end = parts
        .iter()
        .rposition(|part| !part.is_empty())
        .map_or(0, |last| last + 1);
    parts.truncate(end);
    parts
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
    use d2r_core::codec_tables::Category;
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language;
    use d2r_save::item::Item;

    use super::search_items;
    use crate::models::items::{Facet, ItemPage, ItemRecord};
    use crate::scan::search_index::{IndexedItem, ItemQuery, Sort};

    /// The item number `n` of the active character Azula, named `name`, changed by `change`.
    fn item(n: usize, name: &str, change: impl FnOnce(&mut ItemRecord)) -> IndexedItem {
        let mut record = ItemRecord {
            id: format!("/Azula#{n}"),
            item: ItemDescriber::game().describe_item(
                &Item {
                    code: "r08".to_owned(),
                    ..Item::new(0)
                },
                1,
                Language::En,
            ),
            owner_type: "character".to_owned(),
            owner_id: "/Azula".to_owned(),
            owner_name: "Azula".to_owned(),
            owner_class: Some("Warlock".to_owned()),
            folder: String::new(),
            archived: false,
            location: "inventory".to_owned(),
            location_label: "Inventory".to_owned(),
            x: 0,
            y: 0,
        };
        record.item.name = name.to_owned();
        change(&mut record);
        IndexedItem::new(record)
    }

    /// The item number `n`, named `name`, as it is.
    fn named(n: usize, name: &str) -> IndexedItem {
        item(n, name, |_| {})
    }

    /// Identifiers of the items of each entry of `page`.
    fn entries(page: &ItemPage) -> Vec<Vec<&str>> {
        page.entries
            .iter()
            .map(|group| group.items.iter().map(|r| r.id.as_str()).collect())
            .collect()
    }

    #[test]
    fn the_items_are_sorted_by_normalized_name_like_java_strings_then_paged() {
        // `String.compareTo` compares UTF-16 units: a character beyond U+FFFF (a surrogate
        // pair, from U+D800) comes before U+FF5E, unlike in the order of `str`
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
                    size,
                    ..ItemQuery::default()
                },
            )
        };
        let all = page(0, 0);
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
                ["/Azula#2"],
                ["/Azula#0"]
            ]
        );
        let second = page(1, 2);
        assert_eq!((second.page, second.size), (1, 2));
        assert_eq!(entries(&second), [["/Azula#4"], ["/Azula#2"]]);
        assert_eq!(entries(&page(2, 2)), [["/Azula#0"]]);
        assert!(entries(&page(3, 2)).is_empty());
    }

    #[test]
    fn the_page_and_its_size_are_bounded() {
        let items: Vec<IndexedItem> = (0..1002).map(|n| named(n, "Zod")).collect();
        let bounds =
            [(-3, -1), (0, 1), (0, 1000), (0, 1001), (i32::MAX, 1000)].map(|(page, size)| {
                let found = search_items(
                    &items,
                    &ItemQuery {
                        page,
                        size,
                        ..ItemQuery::default()
                    },
                );
                (found.page, found.size, found.entries.len())
            });
        assert_eq!(
            bounds,
            [
                (0, 100, 100),
                (0, 1, 1),
                (0, 1000, 1000),
                (0, 1000, 1000),
                (i32::MAX, 1000, 0)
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
            item.category_label = category.label(Language::En);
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

    #[test]
    fn codes_are_split_on_commas_like_java() {
        // `String.split` drops the trailing empty strings: `,` asks for no code
        let found = [
            Some("uap,r07"),
            Some(","),
            Some(",uap"),
            Some("cm3,"),
            Some("cm3,,"),
            Some("uap,,r07"),
        ]
        .map(|code| entries(&filtered(&assorted(), [None, None, code])).len());
        assert_eq!(found, [2, 8, 1, 2, 2, 2]);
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
                "runeword:spirit",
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
                size: 3,
                ..ItemQuery::default()
            },
        );
        assert_eq!(
            entries(&paged),
            [vec!["/Azula#6", "/Azula#3"], vec!["/Azula#1"]]
        );
    }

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
