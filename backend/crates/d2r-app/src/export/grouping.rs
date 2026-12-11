//! Items of the export grouped by sheet.

use d2r_core::language::Language;

use crate::export::sheet::Sheet;
use crate::models::export::ExportSheet;
use crate::models::items::ItemRecord;

/// The sheets of `items`, in the order of [`Sheet::ALL`], each with its items in the order of
/// `items`; an item that is not exported is dropped, and a sheet without items is absent.
pub fn group<'a>(
    items: impl IntoIterator<Item = &'a ItemRecord>,
) -> Vec<(Sheet, Vec<&'a ItemRecord>)> {
    let sorted: Vec<(Sheet, &ItemRecord)> = items
        .into_iter()
        .filter_map(|record| Some((Sheet::of(&record.item)?, record)))
        .collect();
    Sheet::ALL
        .into_iter()
        .map(|sheet| {
            let items: Vec<&ItemRecord> = sorted
                .iter()
                .filter(|(of, _)| *of == sheet)
                .map(|(_, record)| *record)
                .collect();
            (sheet, items)
        })
        .filter(|(_, items)| !items.is_empty())
        .collect()
}

/// The sheets of the JSON export from `groups` (see [`group`]), labelled in `language`, the
/// interface language.
pub fn json_sheets<'a>(
    groups: Vec<(Sheet, Vec<&'a ItemRecord>)>,
    language: Language,
) -> Vec<ExportSheet<'a>> {
    groups
        .into_iter()
        .map(|(sheet, items)| ExportSheet {
            sheet: sheet.key(),
            label: sheet.label(language),
            items,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::language::Language::{En, Fr};
    use d2r_save::item::{
        Item, QUALITY_INFERIOR, QUALITY_MAGIC, QUALITY_NORMAL, QUALITY_SUPERIOR, QUALITY_UNIQUE,
    };

    use super::{group, json_sheets};
    use crate::export::sheet::Sheet;
    use crate::models::export::ExportSheet;
    use crate::models::items::ItemRecord;

    /// The item `id` of `code` and `quality`, in the inventory of an active character.
    fn record(id: &str, code: &str, quality: i32) -> ItemRecord {
        ItemRecord {
            id: id.to_owned(),
            item: ItemDescriber::game().describe_item(
                &Item {
                    code: code.to_owned(),
                    quality,
                    ..Item::new(0)
                },
                50,
                En,
            ),
            owner_type: "character".to_owned(),
            owner_id: "/Lydia".to_owned(),
            owner_name: "Lydia".to_owned(),
            owner_class: Some("Amazon".to_owned()),
            folder: String::new(),
            archived: false,
            location: "inventory".to_owned(),
            location_label: "Inventory".to_owned(),
            x: 0,
            y: 0,
        }
    }

    /// Identifiers of the items of each sheet of `groups`.
    fn ids<'a>(groups: &[(Sheet, Vec<&'a ItemRecord>)]) -> Vec<(Sheet, Vec<&'a str>)> {
        groups
            .iter()
            .map(|(sheet, items)| (*sheet, items.iter().map(|item| item.id.as_str()).collect()))
            .collect()
    }

    #[test]
    fn the_items_are_grouped_by_sheet_in_the_order_of_the_sheets_then_of_the_items() {
        // El rune, Hand Axes, Key of Terror
        let items = [
            record("rune", "r01", QUALITY_NORMAL),
            record("magic axe", "hax", QUALITY_MAGIC),
            record("unique axe", "hax", QUALITY_UNIQUE),
            record("key", "pk1", QUALITY_NORMAL),
            record("other magic axe", "hax", QUALITY_MAGIC),
        ];
        assert_eq!(
            ids(&group(&items)),
            [
                (Sheet::Uniques, vec!["unique axe"]),
                (Sheet::Magic, vec!["magic axe", "other magic axe"]),
                (Sheet::RunesGemsMaterials, vec!["rune", "key"]),
            ]
        );
    }

    #[test]
    fn superior_normal_and_inferior_items_share_a_sheet_in_the_order_of_the_items() {
        // Hand Axes
        let items = [
            record("normal axe", "hax", QUALITY_NORMAL),
            record("superior axe", "hax", QUALITY_SUPERIOR),
            record("inferior axe", "hax", QUALITY_INFERIOR),
            record("other normal axe", "hax", QUALITY_NORMAL),
        ];
        assert_eq!(
            ids(&group(&items)),
            [(
                Sheet::Normal,
                vec![
                    "normal axe",
                    "superior axe",
                    "inferior axe",
                    "other normal axe"
                ]
            )]
        );
    }

    #[test]
    fn the_items_that_are_not_exported_are_dropped() {
        // Super Healing Potion, Scroll of Town Portal, Tome of Identify, Arrows, Bolts,
        // Horadric Cube, Key, Hand Axe
        let items = [
            record("potion", "hp5", QUALITY_NORMAL),
            record("scroll", "tsc", QUALITY_NORMAL),
            record("tome", "ibk", QUALITY_NORMAL),
            record("arrows", "aqv", QUALITY_MAGIC),
            record("bolts", "cqv", QUALITY_NORMAL),
            record("cube", "box", QUALITY_NORMAL),
            record("key", "key", QUALITY_NORMAL),
            record("axe", "hax", QUALITY_NORMAL),
        ];
        assert_eq!(ids(&group(&items)), [(Sheet::Normal, vec!["axe"])]);
    }

    #[test]
    fn nothing_to_export_gives_no_sheet() {
        assert_eq!(group(&[record("potion", "hp5", QUALITY_NORMAL)]), []);
        assert_eq!(group(&[]), []);
    }

    #[test]
    fn the_items_of_the_archived_characters_are_exported_like_the_others() {
        let archived = ItemRecord {
            folder: "Mules".to_owned(),
            archived: true,
            ..record("archived axe", "hax", QUALITY_UNIQUE)
        };
        let items = [record("active axe", "hax", QUALITY_UNIQUE), archived];
        let groups = group(&items);
        assert_eq!(
            ids(&groups),
            [(Sheet::Uniques, vec!["active axe", "archived axe"])]
        );
        assert_eq!(groups[0].1[1], &items[1]);
    }

    #[test]
    fn the_sheets_of_the_json_export_are_keyed_and_labelled_in_the_interface_language() {
        let unique = record("unique axe", "hax", QUALITY_UNIQUE);
        let rune = record("rune", "r01", QUALITY_NORMAL);
        let key = record("key", "pk1", QUALITY_NORMAL);
        let groups = vec![
            (Sheet::Runewords, vec![&unique]),
            (Sheet::RunesGemsMaterials, vec![&rune, &key]),
        ];
        assert_eq!(
            json_sheets(groups, Fr),
            [
                ExportSheet {
                    sheet: "runewords",
                    label: "Mots runiques",
                    items: vec![&unique],
                },
                ExportSheet {
                    sheet: "materials",
                    label: "Runes, gemmes et matériaux",
                    items: vec![&rune, &key],
                },
            ]
        );
    }
}
