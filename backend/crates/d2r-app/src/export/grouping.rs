//! Items of the export grouped by sheet.

use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;

use crate::export::export_dto::ExportSheet;
use crate::export::sheet::Sheet;
use crate::scan::items_dto::ItemRecord;

/// The sheets of `items`, items of saves of the kind of game `kind`, in the order of
/// [`Sheet::ALL`], each with its items in the order of `items`; a sheet without items is
/// absent.
pub fn group<'a>(
    kind: GameKind,
    items: impl IntoIterator<Item = &'a ItemRecord>,
) -> Vec<(Sheet, Vec<&'a ItemRecord>)> {
    let sorted: Vec<(Sheet, &ItemRecord)> = items
        .into_iter()
        .filter_map(|record| Some((Sheet::of(kind, &record.item)?, record)))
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
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_save::item::{Item, QualityData};
    use d2r_test_tag::tag;

    use super::{group, json_sheets};
    use crate::export::export_dto::ExportSheet;
    use crate::export::sheet::Sheet;
    use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};

    /// Row of no unique and no set item: the item keeps the name of its base.
    const NO_ROW: u16 = 4095;
    // quality data without affix nor known row
    const INFERIOR: QualityData = QualityData::Inferior { row: None };
    const NORMAL: QualityData = QualityData::Normal { charm_affix: None };
    const SUPERIOR: QualityData = QualityData::Superior { row: 0 };
    const MAGIC: QualityData = QualityData::Magic {
        prefix: 0,
        suffix: 0,
    };
    const UNIQUE: QualityData = QualityData::Unique { row: NO_ROW };

    /// The item `id` of `code` and `quality`, in the inventory of an active character.
    fn record(id: &str, code: &str, quality: QualityData) -> ItemRecord {
        ItemRecord {
            id: id.to_owned(),
            item: ItemDescriber::game(GameKind::Warlock).describe_item(
                &Item {
                    code: code.to_owned(),
                    quality,
                    ..Item::new(0)
                },
                50,
                En,
            ),
            owner_type: OwnerKind::Character,
            owner_id: "/Lydia".to_owned(),
            owner_name: "Lydia".to_owned(),
            owner_class: Some("Amazon".to_owned()),
            owner_class_id: Some(0),
            folder: String::new(),
            archived: false,
            location: Location::Inventory,
            location_label: "Inventory".to_owned(),
            x: 0,
            y: 0,
            content_hash: ContentHash(0),
            compact: false,
            duplicate_id: false,
        }
    }

    /// Identifiers of the items of each sheet of `groups`.
    fn ids<'a>(groups: &[(Sheet, Vec<&'a ItemRecord>)]) -> Vec<(Sheet, Vec<&'a str>)> {
        groups
            .iter()
            .map(|(sheet, items)| (*sheet, items.iter().map(|item| item.id.as_str()).collect()))
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_items_are_grouped_by_sheet_in_the_order_of_the_sheets_then_of_the_items() {
        // El rune, Hand Axes, Key of Terror
        let items = [
            record("rune", "r01", NORMAL),
            record("magic axe", "hax", MAGIC),
            record("unique axe", "hax", UNIQUE),
            record("key", "pk1", NORMAL),
            record("other magic axe", "hax", MAGIC),
        ];
        assert_eq!(
            ids(&group(GameKind::Warlock, &items)),
            [
                (Sheet::Uniques, vec!["unique axe"]),
                (Sheet::Magic, vec!["magic axe", "other magic axe"]),
                (Sheet::RunesGemsMaterials, vec!["rune", "key"]),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn superior_normal_and_inferior_items_share_a_sheet_in_the_order_of_the_items() {
        // Hand Axes
        let items = [
            record("normal axe", "hax", NORMAL),
            record("superior axe", "hax", SUPERIOR),
            record("inferior axe", "hax", INFERIOR),
            record("other normal axe", "hax", NORMAL),
        ];
        assert_eq!(
            ids(&group(GameKind::Warlock, &items)),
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

    #[tag(unit)]
    #[test]
    fn the_miscellaneous_items_but_the_potions_are_grouped_like_the_other_items() {
        // Super Healing Potion, Scroll of Town Portal, Tome of Identify, Arrows, Bolts,
        // Horadric Cube, Key, Hand Axe, Oil Potion
        let items = [
            record("potion", "hp5", NORMAL),
            record("scroll", "tsc", NORMAL),
            record("tome", "ibk", NORMAL),
            record("arrows", "aqv", MAGIC),
            record("bolts", "cqv", NORMAL),
            record("cube", "box", NORMAL),
            record("key", "key", NORMAL),
            record("axe", "hax", NORMAL),
            record("throwing potion", "ops", NORMAL),
        ];
        assert_eq!(
            ids(&group(GameKind::Warlock, &items)),
            [
                (Sheet::Magic, vec!["arrows"]),
                (Sheet::Normal, vec!["axe"]),
                (
                    Sheet::RunesGemsMaterials,
                    vec!["scroll", "tome", "bolts", "cube", "key"]
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn nothing_to_export_gives_no_sheet() {
        assert_eq!(
            group(GameKind::Warlock, &[record("potion", "hp5", NORMAL)]),
            []
        );
        assert_eq!(group(GameKind::Warlock, &[]), []);
    }

    #[tag(unit)]
    #[test]
    fn the_items_of_the_archived_characters_are_exported_like_the_others() {
        let archived = ItemRecord {
            folder: "Mules".to_owned(),
            archived: true,
            ..record("archived axe", "hax", UNIQUE)
        };
        let items = [record("active axe", "hax", UNIQUE), archived];
        let groups = group(GameKind::Warlock, &items);
        assert_eq!(
            ids(&groups),
            [(Sheet::Uniques, vec!["active axe", "archived axe"])]
        );
        assert_eq!(groups[0].1[1], &items[1]);
    }

    #[tag(unit)]
    #[test]
    fn the_sheets_of_the_json_export_are_keyed_and_labelled_in_the_interface_language() {
        let unique = record("unique axe", "hax", UNIQUE);
        let rune = record("rune", "r01", NORMAL);
        let key = record("key", "pk1", NORMAL);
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
