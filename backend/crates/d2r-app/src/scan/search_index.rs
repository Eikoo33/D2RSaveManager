//! Search index of the items: each listed item with the text the search looks into.

use std::collections::BTreeSet;

use d2r_core::describe::described_item::DescribedItem;
use d2r_core::search::{matches, parse_query, socket_text, words};

use crate::page_size::PageSize;
use crate::scan::items_dto::ItemRecord;

/// A listed item and the text the search looks into.
#[derive(Debug, PartialEq)]
pub struct IndexedItem {
    /// The item and where it lies.
    pub record: ItemRecord,
    /// Its searched text, from [`search_text`].
    pub search_text: String,
}

impl IndexedItem {
    /// `record`, indexed.
    pub fn new(record: ItemRecord) -> Self {
        IndexedItem {
            search_text: search_text(&record),
            record,
        }
    }
}

/// Which owners the search looks into, by where they lie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    /// Active and archived owners.
    #[default]
    All,
    /// The owners of the save folder itself.
    Active,
    /// The owners of the archive folders.
    Archived,
}

/// Order of the results of an item search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    /// By normalized name.
    #[default]
    Name,
    /// By normalized owner name, then by name.
    Owner,
    /// By quality (unique, set, runeword, rare, crafted, magic, tempered, superior, normal,
    /// inferior, then the others), then by name.
    Quality,
    /// By required level, highest first (none counts as 0), then by name.
    Level,
}

/// An item search: its filters, its order and its page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemQuery {
    /// Searched text, in the syntax of `parse_query`; none or blank for all.
    pub q: Option<String>,
    /// Keys of the only categories, separated by commas (`helm,tors`), none or blank for all.
    pub category: Option<String>,
    /// Codes of the only bases, separated by commas (`cm3,cs2`), none or blank for all.
    pub code: Option<String>,
    /// Keys of the only qualities, separated by commas (`rare,magic`; `runeword` for the
    /// runewords), none or blank for all.
    pub quality: Option<String>,
    /// Active or archived owners only.
    pub scope: Scope,
    /// Identifier of the only owner, none or blank for all.
    pub owner: Option<String>,
    /// `Some(true)`: ethereal items only; otherwise, ethereal or not.
    pub ethereal: Option<bool>,
    /// Minimum number of sockets.
    pub min_sockets: Option<u32>,
    /// `Some(ids)`: only the items whose identifier (`ItemRecord.id`) is in `ids`;
    /// otherwise, every item.
    pub ids: Option<BTreeSet<String>>,
    /// Key of the only group (`ItemGroup.key`), compared as given; none or blank for all.
    pub key: Option<String>,
    /// Order of the results.
    pub sort: Sort,
    /// Number of the page, from 0.
    pub page: u32,
    /// Entries per page.
    pub size: ItemPageSize,
}

/// Size of a page of the item search: from 1 to 1000 entries, 100 by default.
pub type ItemPageSize = PageSize<1000, 100>;

/// The items of `items` kept by the filters of `query`, in their order.
pub fn matching<'a>(items: &'a [IndexedItem], query: &ItemQuery) -> Vec<&'a IndexedItem> {
    let terms = parse_query(query.q.as_deref());
    items
        .iter()
        .filter(|item| query.keeps(&item.record) && matches(&item.search_text, &terms))
        .collect()
}

impl ItemQuery {
    /// Whether `record` passes every filter.
    fn keeps(&self, record: &ItemRecord) -> bool {
        self.scope.holds(record)
            && self.owns(record)
            && (self.ethereal != Some(true) || record.item.ethereal)
            && self
                .min_sockets
                .is_none_or(|min| record.item.sockets >= min)
            && self.ids.as_ref().is_none_or(|ids| ids.contains(&record.id))
    }

    /// Whether the owner of `record` is the one asked, if any (compared as given).
    fn owns(&self, record: &ItemRecord) -> bool {
        match self.owner.as_deref() {
            Some(owner) if !owner.trim().is_empty() => record.owner_id == owner,
            _ => true,
        }
    }
}

impl Scope {
    /// Whether the owner of `record` is in the scope.
    fn holds(self, record: &ItemRecord) -> bool {
        match self {
            Scope::All => true,
            Scope::Active => !record.archived,
            Scope::Archived => record.archived,
        }
    }
}

/// Searched text of an item, in the form of `words`: its description, its socketed items, then
/// its owner, location, class and archive folder.
pub fn search_text(record: &ItemRecord) -> String {
    let mut text = String::new();
    append_item(&mut text, &record.item);
    text.push('\n');
    text.push_str(&record.owner_name);
    text.push('\n');
    text.push_str(&record.location_label);
    if let Some(class) = &record.owner_class {
        text.push('\n');
        text.push_str(class);
    }
    if record.archived {
        text.push('\n');
        text.push_str(&record.folder);
    }
    words(&text)
}

/// Appends to `text` one line per field of `item` searched, then its socketed items.
fn append_item(text: &mut String, item: &DescribedItem) {
    for field in [
        item.name.as_str(),
        &item.base_name,
        &item.code,
        item.category_label,
        item.quality_label,
    ] {
        text.push_str(field);
        text.push('\n');
    }
    if item.ethereal {
        text.push_str("ethere ethereal\n");
    }
    if item.sockets > 0 {
        text.push_str(&socket_text(item.sockets));
        text.push('\n');
    }
    for line in item.properties.iter().chain(&item.set_bonuses) {
        text.push_str(line);
        text.push('\n');
    }
    for child in &item.socketed {
        append_item(text, child);
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::described_item::DescribedItem;
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_save::item::Item;
    use d2r_test_tag::tag;

    use super::{IndexedItem, ItemQuery, Scope, matching, search_text};
    use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};

    /// A described item: `name`, its base, code, category and quality labels, ethereal,
    /// `sockets`, `properties`, set bonuses and socketed items.
    fn described(
        [name, base_name, code, category_label, quality_label]: [&'static str; 5],
        ethereal: bool,
        sockets: u32,
        [properties, set_bonuses]: [&[&str]; 2],
        socketed: Vec<DescribedItem>,
    ) -> DescribedItem {
        let strings = |lines: &[&str]| lines.iter().map(|line| (*line).to_owned()).collect();
        DescribedItem {
            name: name.to_owned(),
            base_name: base_name.to_owned(),
            code: code.to_owned(),
            category_label,
            quality_label,
            ethereal,
            sockets,
            properties: strings(properties),
            set_bonuses: strings(set_bonuses),
            socketed,
            ..ItemDescriber::game(GameKind::Warlock).describe_item(
                &Item {
                    code: "r08".to_owned(),
                    ..Item::new(0)
                },
                1,
                Language::En,
            )
        }
    }

    /// `item` held by the owner `owner_name` of class `owner_class`, in `folder`.
    fn record(
        item: DescribedItem,
        owner_name: &str,
        owner_class: Option<&str>,
        folder: &str,
        location_label: &str,
    ) -> ItemRecord {
        ItemRecord {
            id: format!("{folder}/{owner_name}#0"),
            item,
            owner_type: OwnerKind::Character,
            owner_id: format!("{folder}/{owner_name}"),
            owner_name: owner_name.to_owned(),
            owner_class: owner_class.map(str::to_owned),
            owner_class_id: owner_class.map(|_| 7),
            folder: folder.to_owned(),
            archived: !folder.is_empty(),
            location: Location::Inventory,
            location_label: location_label.to_owned(),
            x: 0,
            y: 0,
            content_hash: ContentHash(0),
            compact: false,
            duplicate_id: false,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_searched_text_holds_the_item_its_socketed_items_then_where_it_lies() {
        let tal = described(
            ["Tal Rune", "Tal Rune", "r07", "Runes", "Normal"],
            false,
            0,
            [&["Weapons: 75 Poison Damage"], &[]],
            Vec::new(),
        );
        let spirit = described(
            ["Spirit", "Crystal Sword", "crs", "Swords", "Runeword"],
            true,
            4,
            [
                &["+2 to All Skills", "+25-35% Faster Cast Rate"],
                &["Bonus de l’Été"],
            ],
            vec![tal],
        );
        assert_eq!(
            search_text(&record(
                spirit,
                "Azula",
                Some("Warlock"),
                "Mules",
                "Inventory"
            )),
            " spirit crystal sword crs swords runeword ethere ethereal \
             4 socket 4 sockets 4 socketed 4 serti 4 chasse 4 chasses 4 emplacement 4 emplacements \
             2 to all skills 25 35 faster cast rate bonus de l ete \
             tal rune tal rune r07 runes normal weapons 75 poison damage \
             azula inventory warlock mules "
        );
    }

    #[tag(unit)]
    #[test]
    fn an_active_stash_item_has_neither_class_nor_folder() {
        let jewel = described(
            ["Jewel", "Jewel", "jew", "Jewels", "Magic"],
            false,
            0,
            [&[], &[]],
            Vec::new(),
        );
        assert_eq!(
            search_text(&record(jewel, "Shared", None, "", "Tab 1")),
            " jewel jewel jew jewels magic shared tab 1 "
        );
    }

    /// An item of no interest but where it lies: in `folder`, held by `owner_name`.
    fn held(owner_name: &str, folder: &str) -> IndexedItem {
        held_item(owner_name, folder, false, 0)
    }

    /// An item, `ethereal` or not, with `sockets`, held by `owner_name` in `folder`.
    fn held_item(owner_name: &str, folder: &str, ethereal: bool, sockets: u32) -> IndexedItem {
        let item = described(
            ["Jewel", "Jewel", "jew", "Jewels", "Magic"],
            ethereal,
            sockets,
            [&[], &[]],
            Vec::new(),
        );
        IndexedItem::new(record(item, owner_name, None, folder, "Inventory"))
    }

    /// Identifiers of the items of `items` kept by `query`.
    fn kept(items: &[IndexedItem], query: &ItemQuery) -> Vec<String> {
        matching(items, query)
            .into_iter()
            .map(|item| item.record.id.clone())
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_scope_keeps_the_active_or_the_archived_owners() {
        let items = [held("Azula", ""), held("Lydia", "Mules"), held("Eikar", "")];
        let scoped = [Scope::All, Scope::Active, Scope::Archived].map(|scope| {
            kept(
                &items,
                &ItemQuery {
                    scope,
                    ..ItemQuery::default()
                },
            )
        });
        assert_eq!(
            scoped,
            [
                vec!["/Azula#0", "Mules/Lydia#0", "/Eikar#0"],
                vec!["/Azula#0", "/Eikar#0"],
                vec!["Mules/Lydia#0"],
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_owner_keeps_its_items_only_unless_blank() {
        let items = [held("Azula", ""), held("Lydia", "Mules"), held("Azula", "")];
        let owned = [
            None,
            Some(""),
            Some(" \t"),
            Some("/Azula"),
            Some("Mules/Lydia"),
            Some(" /Azula"),
        ]
        .map(|owner| {
            kept(
                &items,
                &ItemQuery {
                    owner: owner.map(str::to_owned),
                    ..ItemQuery::default()
                },
            )
            .len()
        });
        assert_eq!(owned, [3, 3, 3, 2, 1, 0]);
    }

    #[tag(unit)]
    #[test]
    fn ethereal_keeps_the_ethereal_items_only_when_true() {
        let items = [
            held_item("Azula", "", true, 0),
            held_item("Lydia", "", false, 0),
        ];
        let kept = [None, Some(false), Some(true)].map(|ethereal| {
            kept(
                &items,
                &ItemQuery {
                    ethereal,
                    ..ItemQuery::default()
                },
            )
        });
        assert_eq!(
            kept,
            [
                vec!["/Azula#0", "/Lydia#0"],
                vec!["/Azula#0", "/Lydia#0"],
                vec!["/Azula#0"]
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn identifiers_keep_the_items_named_only_when_given() {
        let items = [held("Azula", ""), held("Lydia", "Mules"), held("Eikar", "")];
        let named = |ids: &[&str]| Some(ids.iter().map(|id| (*id).to_owned()).collect());
        let kept = [
            None,
            named(&[]),
            named(&["Mules/Lydia#0", "/Eikar#0", "/Zoe#0"]),
        ]
        .map(|ids| {
            kept(
                &items,
                &ItemQuery {
                    ids,
                    ..ItemQuery::default()
                },
            )
        });
        assert_eq!(
            kept,
            [
                vec!["/Azula#0", "Mules/Lydia#0", "/Eikar#0"],
                vec![],
                vec!["Mules/Lydia#0", "/Eikar#0"]
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_number_of_sockets_is_searched_in_the_singular_for_one() {
        let items = [
            held_item("Azula", "", false, 0),
            held_item("Lydia", "", false, 1),
            held_item("Eikar", "", false, 2),
        ];
        for (q, found) in [
            ("socket", &["/Lydia#0", "/Eikar#0"][..]),
            ("socketed", &["/Lydia#0", "/Eikar#0"]),
            ("serti", &["/Lydia#0", "/Eikar#0"]),
            ("1 socket", &["/Lydia#0"]),
            ("\"1 socket\"", &["/Lydia#0"]),
            ("2 sockets", &["/Eikar#0"]),
            ("\"2 sockets\"", &["/Eikar#0"]),
            ("\"1 sockets\"", &["/Lydia#0"]),
        ] {
            let query = ItemQuery {
                q: Some(q.to_owned()),
                ..ItemQuery::default()
            };
            assert_eq!(kept(&items, &query), found, "{q}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_minimum_of_sockets_keeps_the_items_with_as_many_or_more() {
        let items = [
            held_item("Azula", "", false, 2),
            held_item("Lydia", "", false, 3),
            held_item("Eikar", "", false, 4),
        ];
        let kept = [None, Some(3)].map(|min_sockets| {
            kept(
                &items,
                &ItemQuery {
                    min_sockets,
                    ..ItemQuery::default()
                },
            )
        });
        assert_eq!(
            kept,
            [
                vec!["/Azula#0", "/Lydia#0", "/Eikar#0"],
                vec!["/Lydia#0", "/Eikar#0"]
            ]
        );
    }

    /// Numbers of sockets of the items found by `q`, among a jewel without socket and swords of
    /// 1, 2, 4 and 6 sockets. The sword of 4 holds a rune, and its properties hold other numbers.
    fn sockets_found(q: &str) -> Vec<u32> {
        let sword = |sockets, properties, socketed| {
            let labels = ["Crystal Sword", "Crystal Sword", "crs", "Swords", "Normal"];
            described(labels, false, sockets, [properties, &[]], socketed)
        };
        let rune = sword(0, &["+2 to Light Radius"], Vec::new());
        let items = [
            sword(0, &["+2 to All Skills"], Vec::new()),
            sword(1, &[], Vec::new()),
            sword(2, &[], Vec::new()),
            sword(4, &["+2 to All Skills", "25% Faster Cast Rate"], vec![rune]),
            sword(6, &["+1 to All Skills"], Vec::new()),
        ]
        .map(|item| IndexedItem::new(record(item, "Azula", None, "", "Tab 2")));
        let query = ItemQuery {
            q: Some(q.to_owned()),
            ..ItemQuery::default()
        };
        matching(&items, &query)
            .into_iter()
            .map(|found| found.record.item.sockets)
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn each_word_of_the_sockets_finds_every_item_with_sockets() {
        for q in [
            "socket",
            "sockets",
            "socketed",
            "serti",
            "châsse",
            "châsses",
            "chasse",
            "CHASSES",
            "emplacement",
            "emplacements",
        ] {
            assert_eq!(sockets_found(q), [1, 2, 4, 6], "{q}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_count_before_a_word_of_the_sockets_finds_that_number_of_sockets_only() {
        for word in [
            "socket",
            "sockets",
            "socketed",
            "serti",
            "châsse",
            "chasses",
            "emplacement",
            "emplacements",
        ] {
            for count in [1, 2, 4, 6] {
                let q = format!("{count} {word}");
                assert_eq!(sockets_found(&q), [count], "{q}");
            }
            for count in [0, 3, 12, 25] {
                let q = format!("{count} {word}");
                assert_eq!(sockets_found(&q), Vec::<u32>::new(), "{q}");
            }
        }
        assert_eq!(sockets_found("sword 4 sockets skills"), [4]);
        assert_eq!(sockets_found("\"2 sockets|4 sockets\""), [2, 4]);
        assert_eq!(sockets_found("sockets -\"4 sockets\""), [1, 2, 6]);
    }

    #[tag(unit)]
    #[test]
    fn a_number_that_is_not_a_count_of_sockets_is_searched_apart() {
        // the owner lies in "Tab 2": every item holds a word that starts with 2
        assert_eq!(sockets_found("2"), [0, 1, 2, 4, 6]);
        assert_eq!(sockets_found("sockets 2"), [1, 2, 4, 6]);
        assert_eq!(sockets_found("25% sockets"), [4]);
        assert_eq!(sockets_found("2 swords"), [0, 1, 2, 4, 6]);
    }

    #[tag(unit)]
    #[test]
    fn a_text_keeps_the_items_whose_searched_text_matches_it() {
        let items = [held("Azula", ""), held("Lydia", "Mules"), held("Eikar", "")];
        let found = [None, Some("azu|lyd -lydia"), Some("MULES jewel")].map(|q| {
            kept(
                &items,
                &ItemQuery {
                    q: q.map(str::to_owned),
                    ..ItemQuery::default()
                },
            )
        });
        assert_eq!(
            found,
            [
                vec!["/Azula#0", "Mules/Lydia#0", "/Eikar#0"],
                vec!["/Azula#0"],
                vec!["Mules/Lydia#0"]
            ]
        );
    }
}
